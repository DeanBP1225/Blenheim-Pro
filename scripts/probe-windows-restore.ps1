# Confirm Chromium resets an outside session.restore_on_startup write on Windows.
# This does not change a real Blenheim profile.
$ErrorActionPreference = "Stop"
$root = Join-Path $env:TEMP "blenheim-restore-probe"
if (Test-Path $root) { Remove-Item -Recurse -Force $root }
New-Item -ItemType Directory -Path (Join-Path $root "Default") | Out-Null
$prefs = Join-Path $root "Default\Preferences"
Set-Content -Path $prefs -Value '{"session":{"restore_on_startup":1}}' -Encoding ascii

$chrome = @(
  "${env:ProgramFiles}\Google\Chrome\Application\chrome.exe",
  "${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe"
) | Where-Object { Test-Path $_ } | Select-Object -First 1

if (-not $chrome) {
  $zip = Join-Path $env:TEMP "blenheim-chromium-probe.zip"
  $api = Invoke-RestMethod -Uri "https://api.github.com/repos/ungoogled-software/ungoogled-chromium-windows/releases/latest" -Headers @{ "User-Agent" = "BlenheimPro-probe" }
  $asset = $api.assets | Where-Object { $_.name -like "ungoogled-chromium_*_windows_x64.zip" -and $_.name -notlike "*installer*" } | Select-Object -First 1
  if (-not $asset) { throw "No Ungoogled Chromium Windows zip in the latest release." }
  Invoke-WebRequest -Uri $asset.browser_download_url -OutFile $zip
  $extract = Join-Path $env:TEMP "blenheim-chromium-probe"
  if (Test-Path $extract) { Remove-Item -Recurse -Force $extract }
  Expand-Archive -Path $zip -DestinationPath $extract
  $chrome = Get-ChildItem -Path $extract -Recurse -Filter chrome.exe | Select-Object -First 1 -ExpandProperty FullName
}
if (-not $chrome) { throw "Chromium was not available for the restore probe." }

$proc = Start-Process -FilePath $chrome -ArgumentList @(
  "--user-data-dir=$root",
  "--no-first-run",
  "--no-default-browser-check",
  "--headless=new",
  "about:blank"
) -PassThru
Start-Sleep -Seconds 8
if (-not $proc.HasExited) { Stop-Process -Id $proc.Id -Force }
Start-Sleep -Seconds 2

$after = Get-Content -Raw -Path $prefs
Write-Output "chrome=$chrome"
Write-Output $after
if ($after -match '"restore_on_startup"\s*:\s*1') {
  throw "Windows Chromium kept an outside session.restore_on_startup write. The 1.2.1 assumption needs another look."
}
Write-Output "Windows Chromium reset the outside restore_on_startup write."
