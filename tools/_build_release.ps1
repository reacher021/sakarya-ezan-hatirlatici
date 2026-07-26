$ErrorActionPreference = 'Stop'
Set-Location 'C:\Users\lenovo\src\serdivan-ezan-hatirlatici'

$env:PATH = "C:\mingw64\bin;" + $env:PATH
$env:CARGO_TARGET_DIR = "C:\Users\lenovo\src\serdivan-ezan-hatirlatici\src-tauri\target"

Write-Output '=== PATH (head) ==='
($env:PATH -split ';') | Select-Object -First 3 | ForEach-Object { Write-Output $_ }
Write-Output ("CARGO_TARGET_DIR=" + $env:CARGO_TARGET_DIR)
$gcc = Get-Command gcc -ErrorAction SilentlyContinue
if ($gcc) { Write-Output ("where gcc=" + $gcc.Source) }

Write-Output '=== npm run build (frontend dist) ==='
npm run build
if ($LASTEXITCODE -ne 0) { throw "npm run build failed: $LASTEXITCODE" }

Write-Output '=== Try npm run tauri:build ==='
$tauriOk = $false
npm run tauri:build
if ($LASTEXITCODE -eq 0) {
  $tauriOk = $true
  Write-Output 'tauri:build SUCCEEDED'
} else {
  Write-Output ("tauri:build FAILED exit=" + $LASTEXITCODE + " - falling back to cargo release")
}

if (-not $tauriOk) {
  Write-Output '=== cargo clean package + release build (custom-protocol default) ==='
  rustup run stable-x86_64-pc-windows-gnu cargo clean --manifest-path src-tauri\Cargo.toml -p sakarya-ezan-hatirlatici
  rustup run stable-x86_64-pc-windows-gnu cargo clean --manifest-path src-tauri\Cargo.toml -p tauri
  rustup run stable-x86_64-pc-windows-gnu cargo build --release --manifest-path src-tauri\Cargo.toml
  if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed: $LASTEXITCODE" }
}

$rel = 'C:\Users\lenovo\src\serdivan-ezan-hatirlatici\src-tauri\target\release\sakarya-ezan-hatirlatici.exe'
if (-not (Test-Path -LiteralPath $rel)) { throw "Release exe missing: $rel" }

$tauriOut = Get-ChildItem 'C:\Users\lenovo\src\serdivan-ezan-hatirlatici\src-tauri\target\release\build' -Directory -Filter 'tauri-*' |
  Where-Object { Test-Path (Join-Path $_.FullName 'output') } |
  Sort-Object LastWriteTime -Descending | Select-Object -First 3
foreach ($d in $tauriOut) {
  $c = Get-Content -LiteralPath (Join-Path $d.FullName 'output') -Raw
  Write-Output ("TAURI_OUT=" + $d.Name)
  if ($c -match 'cargo:dev=true') { Write-Output 'cargo:dev=true BAD' }
  if ($c -match 'cargo:dev=false') { Write-Output 'cargo:dev=false GOOD' }
  if ($c -match 'cargo:rustc-cfg=dev') { Write-Output 'rustc-cfg=dev PRESENT (bad for prod)' } else { Write-Output 'rustc-cfg=dev ABSENT (good)' }
}

$appOut = Get-ChildItem 'C:\Users\lenovo\src\serdivan-ezan-hatirlatici\src-tauri\target\release\build' -Directory -Filter 'sakarya-ezan-hatirlatici-*' |
  Where-Object { Test-Path (Join-Path $_.FullName 'output') } |
  Sort-Object LastWriteTime -Descending | Select-Object -First 2
foreach ($d in $appOut) {
  $c = Get-Content -LiteralPath (Join-Path $d.FullName 'output') -Raw
  Write-Output ("APP_OUT=" + $d.Name)
  if ($c -match 'cargo:rustc-cfg=dev') { Write-Output 'APP rustc-cfg=dev PRESENT (bad)' } else { Write-Output 'APP rustc-cfg=dev ABSENT (good)' }
}

Write-Output ("REL_SIZE=" + (Get-Item $rel).Length)
Write-Output ("REL_MTIME=" + (Get-Item $rel).LastWriteTime)
Write-Output 'BUILD_DONE'
