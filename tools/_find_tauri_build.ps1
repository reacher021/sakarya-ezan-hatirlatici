$ErrorActionPreference = 'Continue'
$root = Join-Path $env:USERPROFILE '.cargo\registry\src'
Get-ChildItem -Path $root -Directory -ErrorAction SilentlyContinue | ForEach-Object {
  Get-ChildItem -Path $_.FullName -Directory -Filter 'tauri-build-*' -ErrorAction SilentlyContinue
} | Sort-Object Name -Descending | Select-Object -First 5 | ForEach-Object {
  Write-Output ("DIR=" + $_.FullName)
  $lib = Join-Path $_.FullName 'src\lib.rs'
  if (Test-Path $lib) { Write-Output ("LIB=" + $lib) }
}

# Also dump the build script output that sets cfg(dev)
$out = 'C:\Users\lenovo\src\serdivan-ezan-hatirlatici\src-tauri\target\release\build\sakarya-ezan-hatirlatici-1ba5c370f1514fdc\output'
if (Test-Path $out) {
  Write-Output '--- BUILD OUTPUT ---'
  Get-Content -LiteralPath $out
}
