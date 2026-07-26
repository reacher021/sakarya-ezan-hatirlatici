$ErrorActionPreference = 'Stop'
$proj = 'C:\Users\lenovo\src\serdivan-ezan-hatirlatici'
$desktop = 'C:\Users\lenovo\OneDrive\Desktop'
$rel = Join-Path $proj 'src-tauri\target\release\sakarya-ezan-hatirlatici.exe'
$desktopExe = Join-Path $desktop 'SakaryaEzanHatirlatici.exe'
$lnkPath = Join-Path $desktop 'Sakarya Ezan Hatirlatıcı.lnk'

Write-Output '=== Kill old processes ==='
Get-Process | Where-Object {
  $_.ProcessName -match 'sakarya-ezan|SakaryaEzan|ezan-hatirlat'
} | ForEach-Object {
  Write-Output ("KILL pid=" + $_.Id + " name=" + $_.ProcessName)
  Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue
}
Start-Sleep -Seconds 1

Write-Output '=== Check release exe ==='
if (-not (Test-Path -LiteralPath $rel)) { throw "Missing release exe: $rel" }
$relItem = Get-Item -LiteralPath $rel
Write-Output ("REL=" + $relItem.FullName + " size=" + $relItem.Length + " mtime=" + $relItem.LastWriteTime)

Write-Output '=== Verify cfg(dev) absent in recent build outputs ==='
$tauriOuts = Get-ChildItem (Join-Path $proj 'src-tauri\target\release\build') -Directory -Filter 'tauri-*' -ErrorAction SilentlyContinue |
  Where-Object { Test-Path (Join-Path $_.FullName 'output') } |
  Sort-Object LastWriteTime -Descending | Select-Object -First 2
foreach ($d in $tauriOuts) {
  $c = Get-Content -LiteralPath (Join-Path $d.FullName 'output') -Raw
  Write-Output ("TAURI_OUT=" + $d.Name + " mtime=" + $d.LastWriteTime)
  if ($c -match 'cargo:dev=false') { Write-Output 'cargo:dev=false GOOD' }
  if ($c -match 'cargo:dev=true') { Write-Output 'cargo:dev=true BAD' }
  if ($c -match 'cargo:rustc-cfg=dev') { Write-Output 'rustc-cfg=dev BAD' } else { Write-Output 'rustc-cfg=dev ABSENT GOOD' }
}
$appOuts = Get-ChildItem (Join-Path $proj 'src-tauri\target\release\build') -Directory -Filter 'sakarya-ezan-hatirlatici-*' -ErrorAction SilentlyContinue |
  Where-Object { Test-Path (Join-Path $_.FullName 'output') } |
  Sort-Object LastWriteTime -Descending | Select-Object -First 2
foreach ($d in $appOuts) {
  $c = Get-Content -LiteralPath (Join-Path $d.FullName 'output') -Raw
  Write-Output ("APP_OUT=" + $d.Name)
  if ($c -match 'cargo:rustc-cfg=dev') { Write-Output 'APP rustc-cfg=dev BAD' } else { Write-Output 'APP rustc-cfg=dev ABSENT GOOD' }
}

Write-Output '=== Remove Desktop VBS/CMD helpers ==='
Get-ChildItem -LiteralPath $desktop -ErrorAction SilentlyContinue |
  Where-Object {
    $_.Extension -match '\.(vbs|cmd|bat)$' -and ($_.Name -match 'Sakarya|Ezan|Hatirlat|Hatırlat')
  } | ForEach-Object {
    Write-Output ("REMOVE=" + $_.FullName)
    Remove-Item -LiteralPath $_.FullName -Force
  }
# Also remove any known bad helpers by wildcard
@(
  'Sakarya*.vbs',
  'Ezan*.vbs',
  'Sakarya*.cmd',
  'Sakarya*.bat',
  'start*ezan*.vbs',
  'start*ezan*.cmd'
) | ForEach-Object {
  Get-ChildItem -LiteralPath $desktop -Filter $_ -ErrorAction SilentlyContinue | ForEach-Object {
    Write-Output ("REMOVE_FILTER=" + $_.FullName)
    Remove-Item -LiteralPath $_.FullName -Force
  }
}

Write-Output '=== Copy release exe to Desktop (ASCII name) ==='
Copy-Item -LiteralPath $rel -Destination $desktopExe -Force
$deskItem = Get-Item -LiteralPath $desktopExe
Write-Output ("DESKTOP_EXE=" + $deskItem.FullName + " size=" + $deskItem.Length + " mtime=" + $deskItem.LastWriteTime)

Write-Output '=== Create/replace .lnk via WScript.Shell COM (not a .vbs file) ==='
# Friendly Turkish display name for the shortcut file
$lnkFriendly = Join-Path $desktop ([char]0x0053 + 'akarya Ezan Hat' + [char]0x0131 + 'rlat' + [char]0x0131 + 'c' + [char]0x0131 + '.lnk')
# Remove any existing Sakarya*.lnk
Get-ChildItem -LiteralPath $desktop -Filter 'Sakarya*.lnk' -ErrorAction SilentlyContinue | ForEach-Object {
  Write-Output ("REMOVE_OLD_LNK=" + $_.FullName)
  Remove-Item -LiteralPath $_.FullName -Force
}

$sh = New-Object -ComObject WScript.Shell
$sc = $sh.CreateShortcut($lnkFriendly)
$sc.TargetPath = $desktopExe
$sc.WorkingDirectory = $desktop
$sc.WindowStyle = 1
$sc.Description = 'Sakarya Ezan Hatirlatıcı'
$sc.IconLocation = $desktopExe + ',0'
$sc.Save()
Write-Output ("LNK=" + $lnkFriendly)
Write-Output ("LNK_TARGET=" + $sc.TargetPath)
Write-Output ("LNK_WORKDIR=" + $sc.WorkingDirectory)

# Verify COM object target
$verify = $sh.CreateShortcut($lnkFriendly)
Write-Output ("VERIFY_TARGET=" + $verify.TargetPath)
if ($verify.TargetPath -ne $desktopExe) { throw 'Shortcut target mismatch' }
if ($verify.TargetPath -match '\.(vbs|cmd|bat)$') { throw 'Shortcut must not target script' }

Write-Output '=== Launch via .lnk (ShellExecute) ==='
Start-Process -FilePath $lnkFriendly
Start-Sleep -Seconds 4

Write-Output '=== Process check ==='
$procs = Get-Process | Where-Object { $_.ProcessName -match 'sakarya-ezan|SakaryaEzan' }
if (-not $procs) {
  # also try by path
  $procs = Get-CimInstance Win32_Process | Where-Object {
    $_.Name -match 'sakarya|SakaryaEzan' -or $_.ExecutablePath -like '*SakaryaEzan*' -or $_.ExecutablePath -like '*sakarya-ezan*'
  }
  foreach ($p in $procs) {
    Write-Output ("PROC_CIM name=" + $p.Name + " pid=" + $p.ProcessId + " path=" + $p.ExecutablePath)
  }
} else {
  foreach ($p in $procs) {
    Write-Output ("PROC name=" + $p.ProcessName + " pid=" + $p.Id + " path=" + $p.Path)
  }
}

# Check for wscript/cscript (should NOT be running for our app)
Get-Process wscript,cscript,cmd -ErrorAction SilentlyContinue | ForEach-Object {
  Write-Output ("WARN_HOST name=" + $_.ProcessName + " pid=" + $_.Id)
}

Write-Output '=== PE subsystem of desktop exe ==='
$fs = [System.IO.File]::OpenRead($desktopExe)
$br = New-Object System.IO.BinaryReader($fs)
$fs.Seek(0x3C, 'Begin') | Out-Null
$pe = $br.ReadInt32()
$fs.Seek($pe + 4 + 20 + 68, 'Begin') | Out-Null
$subsys = $br.ReadUInt16()
$br.Close(); $fs.Close()
Write-Output ("SUBSYSTEM=" + $subsys + " (2=GUI good, 3=CUI bad flash)")

Write-Output 'DEPLOY_DONE'
