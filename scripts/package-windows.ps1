# Build the portable Blenheim Pro Windows x64 zip.
# The zip is the launcher only. Ungoogled Chromium is downloaded on first launch.

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
Set-Location $root

cargo test --workspace
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo build --release -p blenheim-pro --bin BlenheimPro
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$payload = Join-Path $root "target\release\BlenheimPro.exe"
$env:BLENHEIM_PRO_PAYLOAD = $payload
cargo build --release -p blenheim-pro --bin BlenheimProSetup
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$stage = Join-Path $root "dist\BlenheimPro"
if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
New-Item -ItemType Directory -Path $stage | Out-Null
New-Item -ItemType Directory -Path (Join-Path $stage "scripts") | Out-Null

Copy-Item (Join-Path $root "target\release\BlenheimPro.exe") $stage
Copy-Item (Join-Path $root "README.md") $stage
Copy-Item (Join-Path $root "LICENSE") $stage
New-Item -ItemType Directory -Path (Join-Path $stage "assets") | Out-Null
Copy-Item (Join-Path $root "assets\blenheim.svg") (Join-Path $stage "assets\blenheim.svg")
Copy-Item (Join-Path $root "assets\icons") (Join-Path $stage "assets\icons") -Recurse
Copy-Item (Join-Path $root "scripts\install-policies.ps1") (Join-Path $stage "scripts\install-policies.ps1")
New-Item -ItemType File -Path (Join-Path $stage "portable") | Out-Null

$version = ((Select-String -Path (Join-Path $root "Cargo.toml") -Pattern 'version\s*=\s*"([0-9]+\.[0-9]+\.[0-9]+)"' | Select-Object -First 1).Matches[0].Groups[1].Value)
New-Item -ItemType Directory -Path (Join-Path $root "dist") -Force | Out-Null
$zip = Join-Path $root "dist\BlenheimPro-$version-Windows-Portable.zip"
$setup = Join-Path $root "dist\BlenheimPro-$version-Windows-Installer.zip"
$compat = Join-Path $root "dist\DooglePro-Installer-$version-windows-x64.zip"
foreach ($path in @($zip, $setup, $compat)) {
  if (Test-Path $path) { Remove-Item -Force $path }
}
Compress-Archive -Path $stage -DestinationPath $zip
Compress-Archive -Path (Join-Path $root "target\release\BlenheimProSetup.exe") -DestinationPath $setup
$compatStage = Join-Path $root "dist\DoogleProSetup-compat"
if (Test-Path $compatStage) { Remove-Item -Recurse -Force $compatStage }
New-Item -ItemType Directory -Path $compatStage | Out-Null
Copy-Item (Join-Path $root "target\release\BlenheimProSetup.exe") (Join-Path $compatStage "DoogleProSetup.exe")
Compress-Archive -Path (Join-Path $compatStage "DoogleProSetup.exe") -DestinationPath $compat
$sums = Join-Path $root "dist\SHA256SUMS-windows.txt"
@(
  "{0}  {1}" -f (Get-FileHash $zip -Algorithm SHA256).Hash.ToLower(), (Split-Path $zip -Leaf)
  "{0}  {1}" -f (Get-FileHash $setup -Algorithm SHA256).Hash.ToLower(), (Split-Path $setup -Leaf)
  "{0}  {1}" -f (Get-FileHash $compat -Algorithm SHA256).Hash.ToLower(), (Split-Path $compat -Leaf)
) | Set-Content -Path $sums -Encoding ascii
Get-Content $sums
Write-Output "Wrote $zip"
Write-Output "Wrote $setup"
Write-Output "Wrote $compat"
