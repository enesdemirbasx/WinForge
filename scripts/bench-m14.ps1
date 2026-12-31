# M14 olcumleri: bellek, acilis, bos CPU, dosya arama, buyuk dosya kopyalama.
# Yonetici gerektirmez, sistemde kalici degisiklik yapmaz. topbar/rs/reshell/topbar gibi kabuk
# bilesenleri BASLATILMAZ (gorev cubugunu gizlerler); yalniz pencere uygulamalari ve rs.exe CLI olculur.
#   powershell -NoProfile -File scripts\bench-m14.ps1 [-Dir payload] [-SearchTerm notepad]
param(
    [string]$Dir = (Join-Path (Split-Path $PSScriptRoot) 'payload'),
    [string]$SearchTerm = 'notepad',
    [int]$StartupTimeoutMs = 10000,
    [int]$IdleWaitSec = 3,
    [int]$IdleSampleSec = 5
)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$cores = [Environment]::ProcessorCount
"Machine: $([Environment]::MachineName), CPU cores: $cores, OS: $([Environment]::OSVersion.VersionString), RAM: $([math]::Round((Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory/1GB,1)) GB"
"Measured at: $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss'), binaries from: $Dir"
''

# --- Pencere uygulamalari: acilis (MainWindowHandle), bellek, bos CPU ---
"== Window apps =="
"name`tstartup_ms`tWS_MB`tprivate_MB`tCPU_idle_s`tCPU_idle_%1core`tput"
$apps = @(
    @{ file = 'rust-settings.exe'; args = @(); put = 'yes' },
    @{ file = 'Task manager.exe'; args = @(); put = 'yes' },
    @{ file = 'wintools.exe'; args = @(); put = 'yes' },
    @{ file = 'rust-explorer.exe'; args = @(); put = 'yes' },
    @{ file = 'photoview.exe'; args = @(); put = 'panel' },
    @{ file = 'oxid-settings.exe'; args = @(); put = 'panel' },
    @{ file = 'debloat.exe'; args = @(); put = 'panel' },
    @{ file = 'wiztree.exe'; args = @(); put = 'panel' }
)
foreach ($a in $apps) {
    $exe = Join-Path $Dir $a.file
    if (-not (Test-Path -LiteralPath $exe)) { "$($a.file)`tMISSING"; continue }
    $sw = [Diagnostics.Stopwatch]::StartNew()
    try {
        if ($a.args -and $a.args.Count -gt 0) { $p = Start-Process -FilePath $exe -ArgumentList $a.args -PassThru }
        else { $p = Start-Process -FilePath $exe -PassThru }
    } catch { "$($a.file)`tFAILED: $($_.Exception.Message)"; continue }
    $startup = -1
    while ($sw.ElapsedMilliseconds -lt $StartupTimeoutMs) {
        $p.Refresh()
        if ($p.HasExited) { break }
        if ($p.MainWindowHandle -ne [IntPtr]::Zero) { $startup = $sw.ElapsedMilliseconds; break }
        Start-Sleep -Milliseconds 25
    }
    if ($p.HasExited) { "$($a.file)`tEXITED_AFTER_${startup}_ms`tput=$($a.put)"; continue }
    if ($startup -lt 0) { $startup = -1 }
    Start-Sleep -Seconds $IdleWaitSec
    $p.Refresh(); $c0 = $p.TotalProcessorTime.TotalSeconds
    Start-Sleep -Seconds $IdleSampleSec
    $p.Refresh(); $c1 = $p.TotalProcessorTime.TotalSeconds
    $d = $c1 - $c0
    $pct = [math]::Round(100.0 * $d / ($IdleSampleSec * $cores), 2)
    "{0}`t{1}`t{2}`t{3}`t{4:N3}`t{5}`t{6}" -f $a.file, $startup, [math]::Round($p.WorkingSet64/1MB,1), [math]::Round($p.PrivateMemorySize64/1MB,1), $d, $pct, $a.put
    if ($p.MainWindowHandle -ne [IntPtr]::Zero) { [void]$p.CloseMainWindow(); Start-Sleep -Milliseconds 500 }
    if (-not $p.HasExited) { Stop-Process -Id $p.Id -Force }
}
''

# --- Dosya arama: rs.exe CLI + Windows tabanli karsilastirma ---
"== File search '$SearchTerm' =="
$rs = Join-Path $Dir 'rs.exe'
if (Test-Path -LiteralPath $rs) {
    $ErrorActionPreference = 'Continue'
    1..3 | ForEach-Object {
        $t = Measure-Command { $out = & $rs $SearchTerm 2>&1 }
        $lines = @($out | Where-Object { $_ -and "$_".Trim() }).Count
        "rs.exe run {0}: {1:N0} ms, {2} lines: {3}" -f $_, $t.TotalMilliseconds, $lines, (($out | Select-Object -First 1) -replace "`r?`n", ' ')
    }
    $ErrorActionPreference = 'Stop'
} else { "rs.exe missing" }
try {
    $c = New-Object -ComObject ADODB.Connection
    $c.Open("Provider=Search.CollatorDSO;Extended Properties='Application=Windows';")
    1..3 | ForEach-Object {
        $t = Measure-Command { $r = $c.Execute("SELECT System.ItemPath FROM SystemIndex WHERE System.FileName LIKE '%$SearchTerm%'"); $k = 0; while (-not $r.EOF) { $k++; $r.MoveNext() } }
        "Windows Search run {0}: {1:N0} ms, {2} rows" -f $_, $t.TotalMilliseconds, $k
    }
} catch { "Windows Search: unavailable ($($_.Exception.Message))" }
# Windows kabugu: cmd dir /s /b C:\*term* (zaman asimi 180 sn; asilirsa TIMEOUT yazilir)
$psi = New-Object Diagnostics.ProcessStartInfo
$psi.FileName = 'cmd.exe'
$psi.Arguments = "/c dir C:\*$SearchTerm* /s /b 2>nul"
$psi.UseShellExecute = $false; $psi.RedirectStandardOutput = $true; $psi.CreateNoWindow = $true
$pr = [Diagnostics.Process]::Start($psi)
$reader = $pr.StandardOutput.ReadToEndAsync()
$sw = [Diagnostics.Stopwatch]::StartNew()
if ($pr.WaitForExit(180000)) {
    $null = $reader.Result
    $cnt = (@($reader.Result -split "`r?`n") | Where-Object { $_ }).Count
    "dir /s /b C:\ run: {0:N0} ms, {1} lines" -f $sw.ElapsedMilliseconds, $cnt
} else {
    try { $pr.Kill() } catch {}
    "dir /s /b C:\ run: TIMEOUT (>180000 ms)"
}
''

# --- Buyuk dosya kopyalama: 256 MB gecici dosya, Windows Copy-Item (taban) ---
"== Large file copy (256 MB, temp) =="
$tmp = [IO.Path]::GetTempPath()
$src = Join-Path $tmp 'winforge-m14-src.bin'
$dst = Join-Path $tmp 'winforge-m14-dst.bin'
try {
    $bytes = New-Object byte[] (4MB)
    (New-Object Random 42).NextBytes($bytes)
    $fs = [IO.File]::Open($src, 'Create', 'Write')
    try { 1..64 | ForEach-Object { $fs.Write($bytes, 0, $bytes.Length) }; $fs.Flush($true) } finally { $fs.Close() }
    $t = Measure-Command { Copy-Item -LiteralPath $src -Destination $dst -Force }
    $ok = ((Get-Item -LiteralPath $dst).Length -eq (Get-Item -LiteralPath $src).Length)
    "Copy-Item 256 MB: {0:N0} ms, {1:N1} MB/s, equal={2}" -f $t.TotalMilliseconds, (256 / $t.TotalSeconds), $ok
} finally {
    Remove-Item -LiteralPath $src, $dst -Force -ErrorAction SilentlyContinue
}
"not measured: rust-explorer GUI copy speed, GPU usage, window paint time (need interactive GUI / admin tools)"
