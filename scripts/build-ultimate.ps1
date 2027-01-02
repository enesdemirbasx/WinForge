# Builds the WinForge installer (M20): one self-contained exe with every plugin embedded as payload.
#   powershell -ExecutionPolicy Bypass -File scripts\build-ultimate.ps1
# The launcher is the installer, the component manager and the updater. The shipped names are
# WinForgeSetup-x64.exe (installer download) and WinForge.exe (same bytes; asset the auto-updater reads).
# There is no code signing certificate: the file is reported as unsigned and never shown as signed.
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
& "$PSScriptRoot\build-all.ps1"
$src = Join-Path $root 'target\release\plugin-launcher.exe'
if (-not (Test-Path -LiteralPath $src -PathType Leaf)) { throw "Launcher build output not found: $src" }
$outDir = Join-Path $root 'dist'
New-Item -ItemType Directory -Force $outDir | Out-Null
$out = Join-Path $outDir 'WinForgeSetup-x64.exe'
Copy-Item -LiteralPath $src -Destination $out -Force
Copy-Item -LiteralPath $src -Destination (Join-Path $outDir 'WinForge.exe') -Force
Copy-Item -LiteralPath $src -Destination (Join-Path $outDir 'WinForge Ultimate Installer.exe') -Force
$sha = (Get-FileHash -LiteralPath $out -Algorithm SHA256).Hash.ToLower()
$size = [math]::Round((Get-Item -LiteralPath $out).Length / 1MB, 1)
Write-Host "done: $out ($size MB)"
Write-Host "also: dist\WinForge.exe, dist\WinForge Ultimate Installer.exe (same bytes)"
Write-Host "SHA-256: $sha"
Write-Host 'Signature: unsigned (no code signing certificate).'
