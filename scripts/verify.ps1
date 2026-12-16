<#
.SYNOPSIS
  One-command check that Junction installs, passes its tests and builds.

.DESCRIPTION
  Runs, in order:
    1. npm ci                      (clean install from package-lock.json)
    2. npm test                    (Vitest frontend tests)
    3. cargo test                  (Rust backend tests in src-tauri)
    4. npm run tauri build         (frontend + Rust release build + installers)
  Stops at the first failure with a non-zero exit code.

.PARAMETER NoBundle
  Build the app but skip creating the MSI/NSIS installers (faster; this is what CI does on PRs).

.PARAMETER SkipInstall
  Reuse the existing node_modules instead of running npm ci.

.EXAMPLE
  powershell -ExecutionPolicy Bypass -File scripts/verify.ps1
.EXAMPLE
  powershell -ExecutionPolicy Bypass -File scripts/verify.ps1 -NoBundle -SkipInstall
#>
[CmdletBinding()]
param(
  [switch]$NoBundle,
  [switch]$SkipInstall
)

$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent $PSScriptRoot
Push-Location $repoRoot

$results = @()
function Invoke-Step {
  param([string]$Name, [scriptblock]$Command)
  Write-Host ""
  Write-Host "==> $Name" -ForegroundColor Cyan
  $sw = [Diagnostics.Stopwatch]::StartNew()
  & $Command
  $code = $LASTEXITCODE
  $sw.Stop()
  $secs = [math]::Round($sw.Elapsed.TotalSeconds, 1)
  if ($code -ne 0) {
    Write-Host "FAILED: $Name (exit $code, ${secs}s)" -ForegroundColor Red
    Pop-Location
    exit $code
  }
  Write-Host "OK: $Name (${secs}s)" -ForegroundColor Green
  $script:results += "{0,-28} OK  {1,7}s" -f $Name, $secs
}

try {
  if (-not $SkipInstall) {
    Invoke-Step 'npm ci' { npm ci }
  }
  Invoke-Step 'Frontend tests (vitest)' { npm test }
  Invoke-Step 'Rust tests (cargo test)' { cargo test --manifest-path src-tauri/Cargo.toml }
  if ($NoBundle) {
    Invoke-Step 'tauri build --no-bundle' { npm run tauri build -- --no-bundle }
  } else {
    Invoke-Step 'tauri build' { npm run tauri build }
  }
} finally {
  if ((Get-Location).Path -eq $repoRoot) { Pop-Location }
}

Write-Host ""
Write-Host "verify: all steps passed" -ForegroundColor Green
$results | ForEach-Object { Write-Host "  $_" }
if (-not $NoBundle) {
  Write-Host ""
  Write-Host "Installers:"
  Get-ChildItem -Path (Join-Path $repoRoot 'src-tauri/target/release/bundle') -Recurse -Include *.msi, *.exe -ErrorAction SilentlyContinue |
    ForEach-Object { Write-Host "  $($_.FullName)" }
}
exit 0
