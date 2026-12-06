# Builds search-rs and copies the WebView2 loader next to the exe.
# Usage:  .\build.ps1
$ErrorActionPreference = 'Stop'
$env:Path = 'C:\ProgramData\mingw64\mingw64\bin;' + $env:Path

cargo build --release
if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }

$out = Join-Path $PSScriptRoot 'target\release'
$dll = Get-ChildItem (Join-Path $PSScriptRoot 'target\release\build\webview2-com-sys') -Recurse -Filter 'WebView2Loader.dll' |
    Where-Object FullName -match '\\x64\\' | Select-Object -First 1
if ($dll) {
    Copy-Item $dll.FullName (Join-Path $out 'WebView2Loader.dll') -Force
    Write-Host "Copied WebView2Loader.dll (x64)"
}
Write-Host "Done: $out\search-rs.exe"
