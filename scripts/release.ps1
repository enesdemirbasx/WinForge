# Publishes a GitHub release with a fresh WinForge.exe.
#   release.ps1 v0.2.0 [-Notes "text"]
# Rebuilds everything (build-all.ps1), pushes pending changes, tags, uploads the exe.
# For the auto-updater (src/update) it also uploads manifest.txt and manifest.sig, signed with the
# private key in %USERPROFILE%\.winforge\update-signing.key (tools/winforge-sign). Without that key the release stops.
# Finally it points bucket/winforge.json (Scoop) at the new release.
param([Parameter(Mandatory)][string]$Version, [string]$Notes, [string]$Remote = 'origin', [string]$Branch = 'main')
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
Set-Location $root
if ($Version -notmatch '^v\d+\.\d+\.\d+$') { throw 'version must look like v0.2.0' }
# the installer shows its own version (CARGO_PKG_VERSION) and compares it with the latest release
$toml = Get-Content "$root\Cargo.toml" -Raw
$toml = [regex]::Replace($toml, '(?m)^version = "[^"]*"', "version = `"$($Version.TrimStart('v'))`"", 1)
[IO.File]::WriteAllText("$root\Cargo.toml", $toml)
cargo update --workspace --offline; if ($LASTEXITCODE) { throw 'Cargo.lock update failed' } # the build is --locked
& "$PSScriptRoot\build-all.ps1"
cargo build --release -p winforge-sign; if ($LASTEXITCODE) { throw 'winforge-sign build failed' }
# signed before anything is pushed or tagged: a missing key must not leave a half-made release
$dir = Join-Path $env:TEMP "winforge-release-$Version"
if (Test-Path $dir) { Remove-Item $dir -Recurse -Force }
New-Item -ItemType Directory $dir | Out-Null
$exe = Join-Path $dir 'WinForge.exe'
Copy-Item "$root\target\release\plugin-launcher.exe" $exe -Force
# the installer download name (same bytes as WinForge.exe) and a checksum list of every asset
$setup = Join-Path $dir 'WinForgeSetup-x64.exe'
Copy-Item "$root\target\release\plugin-launcher.exe" $setup -Force
$sha = { param($p) (Get-FileHash $p -Algorithm SHA256).Hash.ToLower() }
$sums = @("$(& $sha $exe)  WinForge.exe", "$(& $sha $setup)  WinForgeSetup-x64.exe")
[IO.File]::WriteAllText((Join-Path $dir 'SHA256SUMS.txt'), ($sums -join "`n") + "`n", (New-Object Text.UTF8Encoding $false))
# manifest names are the payload.txt names; the asset gets dots for spaces (GitHub would rename it that way anyway)
$lines = @('winforge-manifest 1', "version $Version", "$(& $sha $exe) WinForge.exe")
# only WinForge.exe is attached (the plugins ride inside it); the manifest lists it alone, which the auto-updater accepts
$manifest = Join-Path $dir 'manifest.txt'
[IO.File]::WriteAllText($manifest, ($lines -join "`n") + "`n", (New-Object Text.UTF8Encoding $false))
& "$root\target\release\winforge-sign.exe" sign $manifest (Join-Path $dir 'manifest.sig')
if ($LASTEXITCODE) { throw 'signing failed: is the key in %USERPROFILE%\.winforge\update-signing.key?' }
$assets = @(Get-ChildItem $dir | ForEach-Object FullName)
& "$PSScriptRoot\publish.ps1" -Message "Release $Version" -Remote $Remote -Branch $Branch
if ($LASTEXITCODE) { throw "publish.ps1 failed; nothing was tagged" }
# never tag a commit the branch on GitHub does not have
$remote = "$(git ls-remote $Remote "refs/heads/$Branch")".Split("`t")[0]
if ($remote -ne (git rev-parse HEAD)) { throw "$Branch on GitHub is not this commit: merge $Remote/$Branch and run the release again" }
git tag $Version
git push $Remote $Version
if ($Notes) {
    # through a file: Windows PowerShell mangles double quotes inside a multi-line argument to a native exe
    $nf = Join-Path $env:TEMP "winforge-notes-$Version.md"
    [IO.File]::WriteAllText($nf, $Notes, (New-Object Text.UTF8Encoding $false))
    gh release create $Version @assets --repo enesdemirbasx/WinForge --title "WinForge $Version" --notes-file $nf
    Remove-Item $nf
}
else { gh release create $Version @assets --repo enesdemirbasx/WinForge --title "WinForge $Version" --generate-notes }
if ($LASTEXITCODE) { throw "gh release create failed (the tag $Version is already pushed: rerun only this step)" }
# Scoop bucket (bucket/winforge.json): point it at the release that now exists
$bucket = "$root\bucket\winforge.json"
$json = [IO.File]::ReadAllText($bucket)
$json = $json -replace '"version": "[^"]*"', "`"version`": `"$($Version.TrimStart('v'))`""
$json = $json -replace '/download/v[^/]+/', "/download/$Version/"
$json = $json -replace '"hash": "[^"]*"', "`"hash`": `"$(& $sha $exe)`""
[IO.File]::WriteAllText($bucket, $json)
& "$PSScriptRoot\publish.ps1" -Message "Scoop: $Version" -Remote $Remote -Branch $Branch
