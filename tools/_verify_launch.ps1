$ErrorActionPreference = 'Continue'
$appDir = Join-Path $env:LOCALAPPDATA 'SakaryaEzanHatirlatici\app'
$dataDir = Join-Path $env:APPDATA 'SakaryaEzanHatirlatici'

Write-Output '=== App dir ==='
Get-ChildItem -LiteralPath $appDir -ErrorAction SilentlyContinue | ForEach-Object {
  Write-Output ("FILE=" + $_.Name + " size=" + $_.Length)
}

Write-Output '=== Process ==='
Get-Process | Where-Object { $_.ProcessName -match 'SakaryaEzan|sakarya-ezan' } | ForEach-Object {
  Write-Output ("PROC=" + $_.ProcessName + " pid=" + $_.Id + " Responding=" + $_.Responding + " path=" + $_.Path)
}

Write-Output '=== Shortcut ==='
$desktop = 'C:\Users\lenovo\OneDrive\Desktop'
$lnk = Get-ChildItem -LiteralPath $desktop -Filter 'Sakarya*.lnk' | Select-Object -First 1
if ($lnk) {
  $sh = New-Object -ComObject WScript.Shell
  $sc = $sh.CreateShortcut($lnk.FullName)
  Write-Output ("LNK_FILE=" + $lnk.FullName)
  Write-Output ("LNK_TARGET=" + $sc.TargetPath)
  Write-Output ("LNK_WORKDIR=" + $sc.WorkingDirectory)
  if ($sc.TargetPath -match '\.(vbs|cmd|bat)$') { Write-Output 'BAD_TARGET_SCRIPT' } else { Write-Output 'TARGET_IS_EXE_OK' }
  if ($sc.WorkingDirectory -eq $appDir) { Write-Output 'WORKDIR_OK' }
}

Write-Output '=== Bare desktop exe? (should be absent) ==='
$bare = Join-Path $desktop 'SakaryaEzanHatirlatici.exe'
Write-Output ("BARE_EXE_EXISTS=" + (Test-Path -LiteralPath $bare))

Write-Output '=== VBS on desktop? ==='
Get-ChildItem -LiteralPath $desktop -Filter '*.vbs' -ErrorAction SilentlyContinue |
  Where-Object { $_.Name -match 'Sakarya|Ezan' } |
  ForEach-Object { Write-Output ("VBS=" + $_.FullName) }

Write-Output '=== Recent logs ==='
if (Test-Path $dataDir) {
  Get-ChildItem -LiteralPath $dataDir -Recurse -File -ErrorAction SilentlyContinue |
    Sort-Object LastWriteTime -Descending | Select-Object -First 8 | ForEach-Object {
      Write-Output ("DATA=" + $_.FullName + " mtime=" + $_.LastWriteTime + " size=" + $_.Length)
    }
  $log = Get-ChildItem -LiteralPath $dataDir -Recurse -Filter '*.log' -ErrorAction SilentlyContinue |
    Sort-Object LastWriteTime -Descending | Select-Object -First 1
  if ($log) {
    Write-Output ("LOG_TAIL=" + $log.FullName)
    Get-Content -LiteralPath $log.FullName -Tail 30 -ErrorAction SilentlyContinue
  }
}

# wscript cmdline if any
Get-CimInstance Win32_Process -Filter "Name='wscript.exe'" -ErrorAction SilentlyContinue | ForEach-Object {
  Write-Output ("WSCRIPT_CMD=" + $_.CommandLine)
}
