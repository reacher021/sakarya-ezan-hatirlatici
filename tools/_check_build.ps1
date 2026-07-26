$ErrorActionPreference = 'Continue'
$proj = 'C:\Users\lenovo\src\serdivan-ezan-hatirlatici'
$rel = Join-Path $proj 'src-tauri\target\release\sakarya-ezan-hatirlatici.exe'
Write-Output ("EXE_EXISTS=" + (Test-Path -LiteralPath $rel))
if (Test-Path -LiteralPath $rel) {
  $i = Get-Item -LiteralPath $rel
  Write-Output ("EXE_SIZE=" + $i.Length)
  Write-Output ("EXE_MTIME=" + $i.LastWriteTime)
}

$buildDir = Join-Path $proj 'src-tauri\target\release\build'
Get-ChildItem $buildDir -Directory -Filter 'tauri-*' -ErrorAction SilentlyContinue |
  Where-Object { Test-Path (Join-Path $_.FullName 'output') } |
  Sort-Object LastWriteTime -Descending | Select-Object -First 3 | ForEach-Object {
    $c = Get-Content -LiteralPath (Join-Path $_.FullName 'output') -Raw
    Write-Output ("TAURI=" + $_.Name + " mtime=" + $_.LastWriteTime)
    if ($c -match 'cargo:dev=false') { Write-Output '  cargo:dev=false' }
    if ($c -match 'cargo:dev=true') { Write-Output '  cargo:dev=true' }
    if ($c -match 'cargo:rustc-cfg=custom_protocol') { Write-Output '  cfg=custom_protocol' }
    if ($c -match 'cargo:rustc-cfg=dev') { Write-Output '  cfg=dev PRESENT' } else { Write-Output '  cfg=dev ABSENT' }
  }

Get-ChildItem $buildDir -Directory -Filter 'sakarya-ezan-hatirlatici-*' -ErrorAction SilentlyContinue |
  Where-Object { Test-Path (Join-Path $_.FullName 'output') } |
  Sort-Object LastWriteTime -Descending | Select-Object -First 2 | ForEach-Object {
    $c = Get-Content -LiteralPath (Join-Path $_.FullName 'output') -Raw
    Write-Output ("APP=" + $_.Name + " mtime=" + $_.LastWriteTime)
    if ($c -match 'cargo:rustc-cfg=dev') { Write-Output '  APP cfg=dev PRESENT BAD' } else { Write-Output '  APP cfg=dev ABSENT GOOD' }
  }

# bundle outputs
$bundle = Join-Path $proj 'src-tauri\target\release\bundle'
if (Test-Path $bundle) {
  Get-ChildItem $bundle -Recurse -File -ErrorAction SilentlyContinue | Select-Object -First 10 | ForEach-Object {
    Write-Output ("BUNDLE=" + $_.FullName + " size=" + $_.Length)
  }
}
