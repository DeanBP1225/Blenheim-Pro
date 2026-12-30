# Confirm what Windows Chromium does with an outside session.restore_on_startup write.
# Uses a throwaway profile. Does not touch a real Blenheim profile.
$ErrorActionPreference = "Stop"

function Get-ProbeChrome {
  $zip = Join-Path $env:TEMP "blenheim-chromium-probe.zip"
  $api = Invoke-RestMethod -Uri "https://api.github.com/repos/ungoogled-software/ungoogled-chromium-windows/releases/latest" -Headers @{ "User-Agent" = "BlenheimPro-probe" }
  $asset = $api.assets | Where-Object { $_.name -like "ungoogled-chromium_*_windows_x64.zip" -and $_.name -notlike "*installer*" } | Select-Object -First 1
  if (-not $asset) { throw "No Ungoogled Chromium Windows zip in the latest release." }
  Write-Host "Downloading $($asset.name)"
  Invoke-WebRequest -Uri $asset.browser_download_url -OutFile $zip
  $extract = Join-Path $env:TEMP "blenheim-chromium-probe"
  if (Test-Path $extract) { Remove-Item -Recurse -Force $extract }
  Expand-Archive -Path $zip -DestinationPath $extract
  $chrome = Get-ChildItem -Path $extract -Recurse -Filter chrome.exe | Select-Object -First 1 -ExpandProperty FullName
  if (-not $chrome) { throw "chrome.exe was not in the Ungoogled Chromium zip." }
  return $chrome
}

function Start-ProbeChrome([string]$chrome, [string]$profile) {
  $chromeArgs = @(
    "--user-data-dir=$profile",
    "--no-first-run",
    "--no-default-browser-check",
    "--disable-gpu",
    "--headless=new",
    "about:blank"
  )
  if (-not (Test-Path -LiteralPath $chrome)) {
    throw "Chromium path is not a file: $chrome"
  }
  return Start-Process -FilePath $chrome -ArgumentList $chromeArgs -PassThru
}

function Wait-ProfileWritten([string]$prefs, [int]$seconds) {
  $deadline = (Get-Date).AddSeconds($seconds)
  while ((Get-Date) -lt $deadline) {
    if (Test-Path $prefs) {
      $text = Get-Content -Raw -Path $prefs
      if ($text -and $text.Length -gt 200 -and $text -match '"profile"') {
        return $text
      }
    }
    Start-Sleep -Seconds 1
  }
  throw "Chromium did not rewrite Preferences within $seconds seconds."
}

function Stop-ProbeChrome($proc) {
  if ($proc -and -not $proc.HasExited) {
    Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
  }
  Start-Sleep -Seconds 2
}

$chrome = [string](Get-ProbeChrome | Select-Object -Last 1)
$root = Join-Path $env:TEMP "blenheim-restore-probe"
if (Test-Path $root) { Remove-Item -Recurse -Force $root }
New-Item -ItemType Directory -Path $root | Out-Null
$prefs = Join-Path $root "Default\Preferences"
$secure = Join-Path $root "Default\Secure Preferences"

Write-Output "chrome=$chrome"
$first = Start-ProbeChrome $chrome $root
try {
  $created = Wait-ProfileWritten $prefs 40
} finally {
  Stop-ProbeChrome $first
}
Write-Output "First launch rewrote Preferences ($($created.Length) bytes)."
Write-Output "Secure Preferences exists: $(Test-Path $secure)"

$data = Get-Content -Raw -Path $prefs | ConvertFrom-Json
if (-not $data.session) {
  $data | Add-Member -NotePropertyName session -NotePropertyValue ([pscustomobject]@{})
}
$data.session | Add-Member -NotePropertyName restore_on_startup -NotePropertyValue 1 -Force
$json = $data | ConvertTo-Json -Depth 100 -Compress
[System.IO.File]::WriteAllText($prefs, $json)
Write-Output "Wrote session.restore_on_startup=1 into Preferences while Chromium was closed."

$second = Start-ProbeChrome $chrome $root
try {
  $after = Wait-ProfileWritten $prefs 40
} finally {
  Stop-ProbeChrome $second
}

Write-Output "Preferences after second launch:"
Write-Output $after
if (Test-Path $secure) {
  $secureText = Get-Content -Raw -Path $secure
  Write-Output "Secure Preferences contains restore_on_startup: $($secureText -match 'restore_on_startup')"
}

$kept = $after -match '"restore_on_startup"\s*:\s*1'
if ($kept) {
  Write-Output "RESULT: Windows Chromium kept the outside restore_on_startup write."
} else {
  Write-Output "RESULT: Windows Chromium reset or dropped the outside restore_on_startup write."
}
