# WinForge M19 - VM'de tek komutla kurulum + otomatik testler + rapor toplama.
#   Yonetici PowerShell'de:  powershell -ExecutionPolicy Bypass -File .\vm-run-tests.ps1
# Kurucu exe'yi bulur (ya da -Installer ile verilir), kurar, dogrular, kaldirir, geri alir, kurtarmayi
# dener ve her adimda vm-collect.ps1 ile rapor uretir. Raporlar -OutDir klasorune yazilir.
# Yalnizca VM'de calistirin: bu betik gercek sistem degisiklikleri yapar (kurulum/kaldirma).
# Elle yapilacak testler: Explorer degistirme (oturum kapat/ac), surum guncelleme (ag/manifest),
# cokme kurtarma (Gorev Yoneticisi'nden oldur), UAC/SmartScreen gozlemi. Bkz. docs\M19_VM_TEST_GUIDE.md.
#requires -Version 5.1
param(
    [string]$Installer = '',
    [string]$OutDir = 'C:\Users\Public\Desktop\winforge-reports',
    [string]$Lang = 'tr',
    [int]$TrialMinutes = 1,
    [switch]$SkipShaCheck
)

$ErrorActionPreference = 'Stop'
$expectedSha = 'de2f32f95ce6bdd7913ad6eca0106f68b0086b9369c99da6346473f7dba6470e'

function Say([string]$Text, [string]$Color = 'Gray') { Write-Host $Text -ForegroundColor $Color }

# ---- yonetici + dosyalar ----
$principal = New-Object Security.Principal.WindowsPrincipal([Security.Principal.WindowsIdentity]::GetCurrent())
if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    Say 'HATA: Bu betik yonetici olarak acilmis PowerShell penceresinde calistirilmalidir.' 'Red'
    exit 1
}

$collect = Join-Path $PSScriptRoot 'vm-collect.ps1'
if (-not (Test-Path -LiteralPath $collect -PathType Leaf)) {
    Say "HATA: vm-collect.ps1 ayni klasorde bulunamadi: $collect" 'Red'
    exit 1
}
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$steps = Join-Path $OutDir 'steps.log'

if (-not $Installer) {
    $candidates = @(
        (Join-Path $PSScriptRoot 'WinForge Ultimate Installer.exe'),
        'C:\Users\Public\Desktop\WinForge Ultimate Installer.exe',
        (Join-Path $env:USERPROFILE 'Desktop\WinForge Ultimate Installer.exe'),
        (Join-Path $env:USERPROFILE 'Downloads\WinForge Ultimate Installer.exe')
    )
    $Installer = $candidates | Where-Object { Test-Path -LiteralPath $_ -PathType Leaf } | Select-Object -First 1
}
if (-not $Installer -or -not (Test-Path -LiteralPath $Installer -PathType Leaf)) {
    Say 'HATA: WinForge Ultimate Installer.exe bulunamadi.' 'Red'
    Say 'Dosyayi masaustune koyun ya da: -Installer "C:\yol\WinForge Ultimate Installer.exe"' 'Yellow'
    exit 1
}
$Installer = (Get-Item -LiteralPath $Installer).FullName
$sha = (Get-FileHash -LiteralPath $Installer -Algorithm SHA256).Hash.ToLower()
Say "Kurucu: $Installer" 'Cyan'
Say "SHA-256: $sha" 'Cyan'
if ($sha -ne $expectedSha) {
    if ($SkipShaCheck) {
        Say "UYARI: SHA-256 beklenenden farkli (beklenen $expectedSha). -SkipShaCheck verildigi icin devam ediliyor." 'Yellow'
    } else {
        Say "HATA: SHA-256 beklenen degerle ayni degil (beklenen $expectedSha)." 'Red'
        Say 'Yeni bir derleme test ediyorsaniz: -SkipShaCheck ekleyin.' 'Yellow'
        exit 1
    }
}

function Log([string]$Text) { Add-Content -LiteralPath $steps -Value $Text -Encoding UTF8 }

# Exe'yi calistirir; ciktiyi ekrana ve steps.log'a yazar; cikis kodunu dondurur.
function Invoke-Logged {
    param([string]$Exe, [string[]]$Arguments)
    $line = "$Exe $($Arguments -join ' ')"
    Log "`n$ $line"
    Say "`n$ $line" 'Cyan'
    $out = & $Exe @Arguments 2>&1 | ForEach-Object { "$_" }
    $code = $LASTEXITCODE
    foreach ($l in @($out)) { if ($null -ne $l -and "$l" -ne '') { Log "$l"; Say "$l" } }
    Log "[exit $code]"
    Say "[exit $code]" 'DarkGray'
    return $code
}

# Exe'yi calistirir; stdout'u dosyaya yazar (buyuk cikti icin, or. JSON onizleme).
function Invoke-Capture {
    param([string]$Exe, [string[]]$Arguments, [string]$OutFile)
    Log "`n$ $Exe $($Arguments -join ' ')"
    Say "`n$ $Exe $($Arguments -join ' ')" 'Cyan'
    $out = & $Exe @Arguments 2>&1 | ForEach-Object { "$_" }
    $code = $LASTEXITCODE
    $text = @($out) -join "`r`n"
    Set-Content -LiteralPath $OutFile -Value $text -Encoding UTF8
    Log "[exit $code] -> $(Split-Path -Leaf $OutFile)"
    Say "[exit $code] -> $(Split-Path -Leaf $OutFile)" 'DarkGray'
    return $code
}

function Get-Report([string]$Label) {
    Say "--- rapor aliniyor: $Label" 'Yellow'
    Log "`n# rapor: $Label"
    & $collect -Label $Label -Installer $Installer -OutDir $OutDir 2>&1 | ForEach-Object { $line = "$_"; Log $line; Say $line }
}

function Copy-Evidence([string]$Suffix) {
    foreach ($p in @('C:\ProgramData\plugin-launcher\install.log', 'C:\Program Files\WinForge\install.log')) {
        if (Test-Path -LiteralPath $p -PathType Leaf) {
            try { Copy-Item -LiteralPath $p -Destination (Join-Path $OutDir ("install-log-$Suffix.txt")) -Force -ErrorAction Stop; Say "kopyalandi: $p -> install-log-$Suffix.txt" }
            catch { Say "kopyalanamadi: $p : $($_.Exception.Message)" 'Yellow' }
        }
    }
    if (Test-Path -LiteralPath 'C:\Program Files\WinForge\journal') {
        try { Copy-Item -LiteralPath 'C:\Program Files\WinForge\journal' -Destination (Join-Path $OutDir 'journal') -Recurse -Force -ErrorAction Stop; Say 'kopyalandi: journal klasoru' }
        catch { Say "journal kopyalanamadi: $($_.Exception.Message)" 'Yellow' }
    }
}

$pluginNames = @('debloat', 'purge', 'wintools', 'rust-shortcuts', 'rust-explorer-app', 'rust-settings', 'photoview', 'wiztree', 'rust-search', 'rtaskmgr-win32', 'topbar')
$failed = @()
$verdict = @{}

Say "==== WinForge M19 otomatik test ====" 'Green'
Say "Rapor klasoru: $OutDir" 'Green'
Log "WinForge M19 otomatik test, kurucu=$Installer, sha256=$sha, dil=$Lang, trial=$TrialMinutes dk"

try {
    # 1) Onceki durum
    Get-Report 'before'

    # 2) Onizleme (degisiklik yapmaz)
    [void](Invoke-Capture $Installer @('install', 'all', '--dry-run', '--json') (Join-Path $OutDir 'install-preview.json'))
    $verdict['preview'] = 'calistirildi: install-preview.json'

    # 3) Temiz kurulum
    $code = Invoke-Logged $Installer @('install', 'all', '--yes', '--lang', $Lang)
    Start-Sleep -Seconds 3
    Get-Report 'after-install'
    Copy-Evidence 'after-install'
    [void](Invoke-Capture $Installer @('list') (Join-Path $OutDir 'list-after-install.txt'))
    if ($code -ne 0) {
        $failed += "install all exit $code"
        $verdict['install'] = "KALDI: exit $code"
        Say 'KURULUM BASARISIZ - sonraki adimlar atlaniyor.' 'Red'
        Log 'KURULUM BASARISIZ - sonraki adimlar atlaniyor.'
    } else {
        $verdict['install'] = 'gecici: kurulum exit 0 (sonuc after-install raporuna bakilir)'

        # 4) Bilesen kaldirma
        $bad = 0
        foreach ($p in $pluginNames) {
            $c = Invoke-Logged $Installer @('uninstall', $p)
            if ($c -ne 0) { $bad++; $failed += "uninstall $p exit $c" }
        }
        Start-Sleep -Seconds 3
        Get-Report 'after-uninstall'
        Copy-Evidence 'after-uninstall'
        [void](Invoke-Capture $Installer @('list') (Join-Path $OutDir 'list-after-uninstall.txt'))
        $verdict['uninstall'] = if ($bad -eq 0) { 'gecici: tum uninstall komutlari exit 0' } else { "KALDI: $bad komut hata verdi" }

        # 5) Rollback testi: yeniden kur, sonra rollback --yes
        $code2 = Invoke-Logged $Installer @('install', 'all', '--yes', '--lang', $Lang)
        if ($code2 -eq 0) {
            $rb = Invoke-Logged $Installer @('rollback', '--yes')
            Start-Sleep -Seconds 2
            Get-Report 'after-rollback'
            Copy-Evidence 'after-rollback'
            $verdict['rollback'] = if ($rb -eq 0) { 'gecici: rollback exit 0 (sonuc after-rollback raporuna bakilir)' } else { "KALDI: rollback exit $rb" }
            if ($rb -ne 0) { $failed += "rollback exit $rb" }
        } else {
            $failed += "yeniden kurulum exit $code2"
            $verdict['rollback'] = "ATLANDI: yeniden kurulum exit $code2"
        }
    }

    # 6) Kurtarma (kurulum yokken de calisir; explorer/Shell'i duzeltir)
    $rc = Invoke-Logged $Installer @('recover', '--yes')
    Start-Sleep -Seconds 2
    Get-Report 'after-recover'
    Copy-Evidence 'after-recover'
    $verdict['recover'] = if ($rc -eq 0) { 'gecici: recover exit 0' } else { "KALDI: recover exit $rc" }
    if ($rc -ne 0) { $failed += "recover exit $rc" }

    # 7) Deneme modu (varsayilan 1 dk; -TrialMinutes 0 ile atlanir)
    if ($TrialMinutes -gt 0) {
        $trc = Invoke-Logged $Installer @('try', "$TrialMinutes")
        Say "Deneme modu basladi; $($TrialMinutes) dakika bekleniyor..." 'Yellow'
        Start-Sleep -Seconds ($TrialMinutes * 60 + 20)
        Get-Report 'after-trial'
        Copy-Evidence 'after-trial'
        $verdict['try'] = if ($trc -eq 0) { "gecici: try $TrialMinutes exit 0, $TrialMinutes dk sonra rapor alindi" } else { "KALDI: try exit $trc" }
        if ($trc -ne 0) { $failed += "try exit $trc" }
    } else {
        $verdict['try'] = 'ATLANDI (-TrialMinutes 0)'
    }

    # 8) Performans (bench.ps1 yanindaysa)
    $bench = Join-Path $PSScriptRoot 'bench.ps1'
    if (Test-Path -LiteralPath $bench -PathType Leaf) {
        Say '--- bench.ps1 calistiriliyor' 'Yellow'
        try {
            $b = & powershell -NoProfile -ExecutionPolicy Bypass -File $bench 2>&1 | ForEach-Object { "$_" }
            Set-Content -LiteralPath (Join-Path $OutDir 'bench.txt') -Value (@($b) -join "`r`n") -Encoding UTF8
            $verdict['bench'] = 'calistirildi: bench.txt'
        } catch {
            $verdict['bench'] = "KALDI: $($_.Exception.Message)"
            $failed += "bench: $($_.Exception.Message)"
        }
    } else {
        $verdict['bench'] = 'ATLANDI: bench.ps1 yok'
    }
} catch {
    $failed += "beklenmeyen hata: $($_.Exception.Message)"
    Say "HATA: $($_.Exception.Message)" 'Red'
    Log "HATA: $($_.Exception.Message)"
} finally {
    # 9) Ozet
    $summary = @()
    $summary += 'WinForge M19 otomatik test ozeti'
    $summary += "zaman=$((Get-Date).ToString('yyyy-MM-dd HH:mm:ss'))"
    $summary += "kurucu=$Installer"
    $summary += "sha256=$sha"
    foreach ($k in @('preview', 'install', 'uninstall', 'rollback', 'recover', 'try', 'bench')) {
        if ($verdict.ContainsKey($k)) { $summary += "$k = $($verdict[$k])" }
    }
    $summary += "hata sayisi=$($failed.Count)"
    foreach ($f in $failed) { $summary += "  - $f" }
    $summary += ''
    $summary += 'Elle yapilacaklar (bu betigin disinda):'
    $summary += '  Test 4: Explorer degistirme - ayarlardan ac, oturum kapat/ac, gozlemle, kapat. after-explorer raporu al.'
    $summary += '  Test 6: Surum guncelleme - ag/manifest gerekir (docs\M19_VM_TEST_GUIDE.md Test 6).'
    $summary += '  Test 8: Cokme kurtarma - rs-shell --overlay acikken topbar.exe oldur; 3 sn ve 2 dk/3 kez kurallarini gozle.'
    $summary += '  Test 9: UAC/SmartScreen ve gizli pencere gozlemi.'
    $summary += '  Test 5 uzun sure: try 15 (15 dakika) ayrica calistirilabilir.'
    Set-Content -LiteralPath (Join-Path $OutDir 'OZET.txt') -Value ($summary -join "`r`n") -Encoding UTF8
    Say "`n===== OZET =====" 'Green'
    foreach ($s in $summary) { Say $s }
    Say "`nRaporlar: $OutDir" 'Green'
    Say 'Bu klasoru (tum dosyalar) ana makinede docs\vm-reports\ altina kopyalayin.' 'Green'
}
if ($failed.Count -gt 0) { exit 1 } else { exit 0 }
