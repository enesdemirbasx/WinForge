# Read-only collector for the M19 VM tests. It changes nothing on the system: it only reads files and registry.
#   powershell -ExecutionPolicy Bypass -File scripts\vm-collect.ps1 -Label before
#   powershell -ExecutionPolicy Bypass -File scripts\vm-collect.ps1 -Label after-install
#   powershell -ExecutionPolicy Bypass -File scripts\vm-collect.ps1 -Label after-uninstall
# Run it as administrator in the VM. It writes vm-report-<Label>-<time>.txt next to the script (or -OutDir)
# and prints the path. Bring the files back to the main machine for comparison.
param(
    [string]$Label = 'now',
    [string]$OutDir = $PSScriptRoot,
    [string]$Installer = ''
)
$ErrorActionPreference = 'Continue'
$stamp = Get-Date -Format 'yyyy-MM-dd HH:mm:ss'
$file = Join-Path $OutDir ("vm-report-{0}-{1}.txt" -f $Label, (Get-Date -Format 'yyyyMMdd-HHmmss'))
$lines = New-Object System.Collections.Generic.List[string]
function Say([string]$text) { $lines.Add($text) }
function Section([string]$title) { Say ''; Say ('===== ' + $title + ' =====') }
function Run([string]$title, [string[]]$exe, [string[]]$argList) {
    Section $title
    Say ('$ ' + $exe + ' ' + ($argList -join ' '))
    & $exe @argList 2>&1 | ForEach-Object { Say ([string]$_) }
    Say ('[exit ' + $LASTEXITCODE + ']')
}
function ShowFile([string]$path, [int]$max = 120) {
    Section ('file: ' + $path)
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) { Say '(missing)'; return }
    $item = Get-Item -LiteralPath $path
    Say ('size ' + $item.Length + ' bytes, modified ' + $item.LastWriteTime)
    $n = 0
    Get-Content -LiteralPath $path -ErrorAction SilentlyContinue | ForEach-Object { $n++; if ($n -le $max) { Say ('  ' + $_) } }
    if ($n -gt $max) { Say ('  ... (' + ($n - $max) + ' more lines)') }
}

Say ('WinForge VM report, label=' + $Label + ', time=' + $stamp)
Say ('user=' + [Security.Principal.WindowsIdentity]::GetCurrent().Name + ', admin=' + ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator))
Say ('script=' + $PSCommandPath)

Section 'system'
$os = Get-CimInstance Win32_OperatingSystem
Say ($os.Caption + ' ' + $os.Version + ' ' + $os.OSArchitecture)
$cs = Get-CimInstance Win32_ComputerSystem
Say ('manufacturer=' + $cs.Manufacturer + ', model=' + $cs.Model + ', cpus=' + $cs.NumberOfLogicalProcessors + ', ramGB=' + [math]::Round($cs.TotalPhysicalMemory / 1GB, 1))
if (Test-Path -LiteralPath $PSCommandPath) { Say ('this script SHA-256=' + (Get-FileHash -LiteralPath $PSCommandPath -Algorithm SHA256).Hash.ToLower()) }

if ($Installer -ne '') {
    Section 'installer file'
    if (Test-Path -LiteralPath $Installer -PathType Leaf) {
        $f = Get-Item -LiteralPath $Installer
        Say ('path=' + $f.FullName + ', bytes=' + $f.Length + ', MB=' + [math]::Round($f.Length / 1MB, 1))
        Say ('sha256=' + (Get-FileHash -LiteralPath $Installer -Algorithm SHA256).Hash.ToLower())
        $sig = Get-AuthenticodeSignature -LiteralPath $Installer
        Say ('signature=' + $sig.Status + ' (unsigned is expected: no code signing certificate)')
    } else { Say 'installer not found: ' + $Installer }
}

Section 'paths: WinForge folders'
foreach ($dir in 'C:\Program Files\WinForge', 'C:\ProgramData\WinForge') {
    Say ('--- ' + $dir)
    if (Test-Path -LiteralPath $dir) {
        Get-ChildItem -LiteralPath $dir -Recurse -Force -ErrorAction SilentlyContinue | ForEach-Object {
            Say ('  ' + $_.FullName + '  ' + $(if ($_.PSIsContainer) { '<dir>' } else { $_.Length }))
        }
    } else { Say '(missing)' }
}

Section 'paths: plugin folders (top level)'
foreach ($dir in 'C:\Program Files\topbar', 'C:\Program Files\rs-search', 'C:\Program Files\rtaskmgr', 'C:\Program Files\photoview', 'C:\Program Files\rust-settings', 'C:\Program Files\rust-shortcuts', 'C:\Program Files\winforge-disk', 'C:\Program Files\wintools', 'C:\Program Files\winforge-files', 'C:\Program Files\debloat', 'C:\Program Files\purge', 'C:\Program Files\rust-explorer') {
    Say ('--- ' + $dir)
    if (Test-Path -LiteralPath $dir) {
        Get-ChildItem -LiteralPath $dir -Force -ErrorAction SilentlyContinue | ForEach-Object {
            Say ('  ' + $_.Name + '  ' + $(if ($_.PSIsContainer) { '<dir>' } else { $_.Length }))
        }
    } else { Say '(missing)' }
}

Section 'processes'
Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -match '^(explorer|rs-shell|topbar|rust-explorer|rust-search|rust-settings|rtaskmgr|plugin-launcher|WinForge|wintools|rs-du|rs-wallpaper|rust-notify|rust-glass)$' } |
    Sort-Object ProcessName, Id | ForEach-Object { Say ('  ' + $_.ProcessName + ' pid=' + $_.Id + ' session=' + $_.SessionId + ' path=' + $_.Path) }

Section 'services'
Get-Service -ErrorAction SilentlyContinue | Where-Object { $_.Name -match 'winforge|rs-' -or $_.DisplayName -match 'winforge' } |
    ForEach-Object { Say ('  ' + $_.Name + ' [' + $_.Status + '] ' + $_.DisplayName) }

Section 'scheduled tasks'
Get-ScheduledTask -ErrorAction SilentlyContinue | Where-Object { $_.TaskName -match 'winforge|rs-|WinForge' } | ForEach-Object {
    $a = ($_.Actions | ForEach-Object { $_.Execute + ' ' + $_.Arguments }) -join '; '
    Say ('  ' + $_.TaskPath + $_.TaskName + ' [' + $_.State + '] ' + $a)
}

Run 'registry: HKLM\SOFTWARE\WinForge' 'reg.exe' @('query', 'HKLM\SOFTWARE\WinForge', '/s')
Run 'registry: HKCU\Software\WinForge' 'reg.exe' @('query', 'HKCU\Software\WinForge', '/s')
Run 'registry: HKCU\Software\rs-shell' 'reg.exe' @('query', 'HKCU\Software\rs-shell', '/s')
Run 'registry: Winlogon (HKCU)' 'reg.exe' @('query', 'HKCU\Software\Microsoft\Windows NT\CurrentVersion\Winlogon', '/v', 'Shell')
Run 'registry: Winlogon (HKLM)' 'reg.exe' @('query', 'HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon', '/v', 'Shell')
Run 'registry: Run (HKCU)' 'reg.exe' @('query', 'HKCU\Software\Microsoft\Windows\CurrentVersion\Run')
Run 'registry: Run (HKLM)' 'reg.exe' @('query', 'HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Run')
Run 'registry: Policies (explorer shell)' 'reg.exe' @('query', 'HKLM\SOFTWARE\Policies\Microsoft\Windows\System', '/v', 'Shell')
Run 'registry: HKLM\SOFTWARE\plugin-launcher' 'reg.exe' @('query', 'HKLM\SOFTWARE\plugin-launcher', '/s')
Run 'registry: IFEO taskmgr.exe (Debugger)' 'reg.exe' @('query', 'HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\taskmgr.exe', '/v', 'Debugger')
Run 'registry: IFEO SearchHost.exe (Debugger)' 'reg.exe' @('query', 'HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\SearchHost.exe', '/v', 'Debugger')
Run 'registry: HKCU Search (SearchboxTaskbarMode)' 'reg.exe' @('query', 'HKCU\Software\Microsoft\Windows\CurrentVersion\Search', '/v', 'SearchboxTaskbarMode')
Run 'service: WSearch (start type)' 'sc.exe' @('qc', 'WSearch')

Section 'journal files'
$journal = 'C:\Program Files\WinForge\journal'
if (Test-Path -LiteralPath $journal) {
    Get-ChildItem -LiteralPath $journal -Filter '*.txt' -ErrorAction SilentlyContinue | ForEach-Object {
        ShowFile $_.FullName 80
    }
} else { Say '(missing, expected before the first install: ' + $journal + ')' }

ShowFile 'C:\ProgramData\plugin-launcher\install.log' 80
ShowFile 'C:\ProgramData\WinForge\recover-report.txt' 80
ShowFile 'C:\ProgramData\WinForge\lang.txt' 5

Section 'installed plugin exes (versions)'
foreach ($d in 'C:\Program Files\WinForge') {
    if (Test-Path -LiteralPath $d) {
        Get-ChildItem -LiteralPath $d -Filter '*.exe' -ErrorAction SilentlyContinue | ForEach-Object {
            Say ('  ' + $_.Name + ' ' + $_.VersionInfo.FileVersion + ' ' + $_.LastWriteTime)
        }
    }
}

$lines | Set-Content -LiteralPath $file -Encoding UTF8
Write-Host ('report written: ' + $file)
