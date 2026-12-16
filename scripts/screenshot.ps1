<#
.SYNOPSIS
  Launch the real Junction build with demo shortcuts and save a screenshot.

.DESCRIPTION
  Testability aid used to produce docs/screenshot.png.
  - Seeds a throwaway config by pointing APPDATA at a temp folder for the
    launched process only. Your real %APPDATA%\Junction\config.json is never
    read or written.
  - Launches src-tauri/target/release/junction.exe (run `npm run tauri build`
    or scripts/verify.ps1 first), waits for the window, captures it and closes
    the app.
  Requires an interactive desktop session.

.EXAMPLE
  powershell -ExecutionPolicy Bypass -File scripts/screenshot.ps1
#>
[CmdletBinding()]
param(
  [string]$Exe,
  [string]$Config,
  [string]$Out,
  [int]$Width = 1500,
  [int]$Height = 720,
  [int]$WaitSeconds = 6
)

$ErrorActionPreference = 'Stop'
# Windows PowerShell 5.1 does not populate $PSScriptRoot inside param defaults.
$repoRoot = Split-Path -Parent $PSScriptRoot
if (-not $Exe)    { $Exe    = Join-Path $repoRoot 'src-tauri\target\release\junction.exe' }
if (-not $Config) { $Config = Join-Path $PSScriptRoot 'demo-config.json' }
if (-not $Out)    { $Out    = Join-Path $repoRoot 'docs\screenshot.png' }
if (-not (Test-Path $Exe)) { throw "App not built: $Exe. Run 'npm run tauri build' first." }

Add-Type -AssemblyName System.Drawing
Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class JxWin {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr h, int x, int y, int w, int ht, bool repaint);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr hdc, uint flags);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int cmd);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("dwmapi.dll")] public static extern int DwmGetWindowAttribute(IntPtr h, int attr, out RECT r, int size);
}
"@
[JxWin]::SetProcessDPIAware() | Out-Null

$tempAppData = Join-Path ([IO.Path]::GetTempPath()) ("junction-demo-" + [guid]::NewGuid().ToString('N'))
$proc = $null

# Everything from creating the temp folder onwards sits inside try/finally, so the
# temp copy of the seed config is removed even if the copy or the launch fails
# (e.g. -Exe points at a file that is not a valid executable).
try {
  New-Item -ItemType Directory -Path (Join-Path $tempAppData 'Junction') -Force | Out-Null
  Copy-Item $Config (Join-Path $tempAppData 'Junction\config.json')

  $psi = New-Object Diagnostics.ProcessStartInfo $Exe
  $psi.UseShellExecute = $false
  $psi.EnvironmentVariables['APPDATA'] = $tempAppData
  $proc = [Diagnostics.Process]::Start($psi)

  $deadline = (Get-Date).AddSeconds(30)
  do { Start-Sleep -Milliseconds 300; $proc.Refresh() } while ($proc.MainWindowHandle -eq [IntPtr]::Zero -and (Get-Date) -lt $deadline)
  $h = $proc.MainWindowHandle
  if ($h -eq [IntPtr]::Zero) { throw 'Junction window did not appear.' }

  [JxWin]::ShowWindow($h, 9) | Out-Null   # SW_RESTORE
  [JxWin]::MoveWindow($h, 80, 80, $Width, $Height, $true) | Out-Null
  [JxWin]::SetForegroundWindow($h) | Out-Null
  Start-Sleep -Seconds $WaitSeconds   # let WebView2 render the cards

  # Visible bounds without the invisible resize border (DWMWA_EXTENDED_FRAME_BOUNDS = 9)
  $r = New-Object JxWin+RECT
  [JxWin]::DwmGetWindowAttribute($h, 9, [ref]$r, [Runtime.InteropServices.Marshal]::SizeOf($r)) | Out-Null
  $w = $r.Right - $r.Left; $ht = $r.Bottom - $r.Top

  # PrintWindow renders from the outer window rect (which includes the invisible
  # resize border), so render that and crop to the visible frame afterwards.
  $wr = New-Object JxWin+RECT
  [JxWin]::GetWindowRect($h, [ref]$wr) | Out-Null
  $full = New-Object Drawing.Bitmap ($wr.Right - $wr.Left), ($wr.Bottom - $wr.Top)
  $g = [Drawing.Graphics]::FromImage($full)
  # PrintWindow with PW_RENDERFULLCONTENT (2) captures the window's own pixels,
  # including WebView2 content, even if another window covers it.
  $hdc = $g.GetHdc()
  $ok = [JxWin]::PrintWindow($h, $hdc, 2)
  $g.ReleaseHdc($hdc)
  if (-not $ok) { $g.CopyFromScreen($wr.Left, $wr.Top, 0, 0, $full.Size) }
  $g.Dispose()
  $crop = New-Object Drawing.Rectangle ($r.Left - $wr.Left), ($r.Top - $wr.Top), $w, $ht
  $bmp = $full.Clone($crop, $full.PixelFormat)
  $full.Dispose()
  New-Item -ItemType Directory -Path (Split-Path -Parent $Out) -Force | Out-Null
  $bmp.Save($Out, [Drawing.Imaging.ImageFormat]::Png)
  $bmp.Dispose()
  Write-Host "Saved $Out (${w}x${ht})"
} finally {
  if ($proc -and -not $proc.HasExited) { $proc.Kill(); $proc.WaitForExit(5000) | Out-Null }
  Remove-Item -Recurse -Force $tempAppData -ErrorAction SilentlyContinue
}
