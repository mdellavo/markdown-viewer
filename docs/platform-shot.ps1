# Screenshots of a native window on Windows, title bar and menus included:
# docs/platform-windows-{light,dark}.png, from docs/screenshot.md with the
# contents sidebar open. The window's frame follows the page's theme.
#
#   cargo build; pwsh docs/platform-shot.ps1
#
# See docs/platform-shot.sh (macOS and Linux) and the "Platform
# screenshots" workflow.
param([string]$Bin = "target\debug\markdown-viewer.exe")
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")

Add-Type -AssemblyName System.Drawing
Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class MdvShot {
  public struct RECT { public int Left, Top, Right, Bottom; }
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hwnd);
  // DWMWA_EXTENDED_FRAME_BOUNDS (9): the visible frame, without the
  // invisible resize borders.
  [DllImport("dwmapi.dll")] public static extern int DwmGetWindowAttribute(IntPtr hwnd, int attr, out RECT rect, int size);
}
"@
[MdvShot]::SetProcessDPIAware() | Out-Null

$work = Join-Path ([IO.Path]::GetTempPath()) ("mdv-shot-" + [guid]::NewGuid())
New-Item -ItemType Directory -Path $work | Out-Null
try {
  foreach ($theme in "light", "dark") {
    # Isolated settings and state: the theme, the open sidebar and the
    # window's place and size come from here, never from your own.
    $state = Join-Path $work "state.json"
    Set-Content -Path $state -Encoding ascii -Value ('{"theme":"' + $theme + '","sidebar":"contents","windows":{"":{"x":80,"y":80,"width":1280,"height":800,"at":1}}}')
    $err = Join-Path $work "err-$theme.txt"
    $env:MARKDOWN_VIEWER_STATE = $state
    $env:MARKDOWN_VIEWER_CONFIG = Join-Path $work "none.toml"
    $env:MARKDOWN_VIEWER_NATIVE_TEST = "shot"
    $p = Start-Process -FilePath $Bin -ArgumentList "--native", "--watch", "docs/screenshot.md" `
      -RedirectStandardError $err -RedirectStandardOutput (Join-Path $work "out-$theme.txt") -PassThru -NoNewWindow
    try {
      # The page reports once its diagrams and math are drawn.
      $hwnd = $null
      for ($i = 0; $i -lt 180 -and -not $hwnd; $i++) {
        Start-Sleep -Milliseconds 500
        $line = Get-Content $err -ErrorAction SilentlyContinue | Where-Object { $_ -like "mdv-native-window *" } | Select-Object -First 1
        $report = Get-Content $err -ErrorAction SilentlyContinue | Where-Object { $_ -like "mdv-native-report *" }
        if ($line -and $report) { $hwnd = [IntPtr][long]($line.Substring(18)) }
      }
      if (-not $hwnd) { Get-Content $err | Write-Host; throw "the window never reported" }
      [MdvShot]::SetForegroundWindow($hwnd) | Out-Null
      Start-Sleep -Seconds 1
      $r = New-Object MdvShot+RECT
      [MdvShot]::DwmGetWindowAttribute($hwnd, 9, [ref]$r, 16) | Out-Null
      $w = $r.Right - $r.Left; $h = $r.Bottom - $r.Top
      $bmp = New-Object System.Drawing.Bitmap $w, $h
      $g = [System.Drawing.Graphics]::FromImage($bmp)
      $g.CopyFromScreen($r.Left, $r.Top, 0, 0, (New-Object System.Drawing.Size $w, $h))
      $out = "docs/platform-windows-$theme.png"
      $bmp.Save((Join-Path (Get-Location) $out), [System.Drawing.Imaging.ImageFormat]::Png)
      $g.Dispose(); $bmp.Dispose()
      Write-Host "wrote $out"
    } finally {
      Stop-Process -Id $p.Id -ErrorAction SilentlyContinue
      $p.WaitForExit()
    }
  }
} finally {
  Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
  Remove-Item Env:MARKDOWN_VIEWER_NATIVE_TEST, Env:MARKDOWN_VIEWER_STATE, Env:MARKDOWN_VIEWER_CONFIG -ErrorAction SilentlyContinue
}
