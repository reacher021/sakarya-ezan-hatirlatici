$ErrorActionPreference = 'Stop'
$proj = 'C:\Users\lenovo\src\serdivan-ezan-hatirlatici'
$release = Join-Path $proj 'src-tauri\target\release'
$desktop = 'C:\Users\lenovo\OneDrive\Desktop'
$appDir = Join-Path $env:LOCALAPPDATA 'SakaryaEzanHatirlatici\app'
$desktopExeName = 'SakaryaEzanHatirlatici.exe'
$relExe = Join-Path $release 'sakarya-ezan-hatirlatici.exe'

Write-Output '=== Find WebView2Loader.dll and sibling deps ==='
$found = @()
Get-ChildItem -LiteralPath $release -Recurse -File -ErrorAction SilentlyContinue |
  Where-Object { $_.Name -match 'WebView2Loader|WebView2' } |
  ForEach-Object {
    Write-Output ("FOUND=" + $_.FullName + " size=" + $_.Length)
    $found += $_
  }

# Also list DLLs next to release exe
Write-Output '=== DLLs beside release exe ==='
Get-ChildItem -LiteralPath $release -File -Filter '*.dll' -ErrorAction SilentlyContinue | ForEach-Object {
  Write-Output ("REL_DLL=" + $_.Name + " size=" + $_.Length)
}

# NSIS installer path
$nsis = Get-ChildItem (Join-Path $release 'bundle\nsis') -Filter '*.exe' -ErrorAction SilentlyContinue | Select-Object -First 1
if ($nsis) { Write-Output ("NSIS=" + $nsis.FullName + " size=" + $nsis.Length) }

if (-not (Test-Path -LiteralPath $relExe)) { throw "Missing release exe: $relExe" }

# Prefer loader from release root or known tauri location
$loader = $null
$candidates = @(
  (Join-Path $release 'WebView2Loader.dll'),
  (Join-Path $release 'webview2loader.dll')
) + @($found | ForEach-Object { $_.FullName })
foreach ($c in $candidates) {
  if ($c -and (Test-Path -LiteralPath $c)) {
    $loader = $c
    break
  }
}
if (-not $loader) {
  # Search cargo registry / tauri crates
  $reg = Join-Path $env:USERPROFILE '.cargo\registry\src'
  Get-ChildItem -Path $reg -Recurse -Filter 'WebView2Loader.dll' -ErrorAction SilentlyContinue |
    Select-Object -First 5 | ForEach-Object {
      Write-Output ("REG_FOUND=" + $_.FullName)
      if (-not $loader) { $loader = $_.FullName }
    }
}
if (-not $loader) { throw 'WebView2Loader.dll not found anywhere' }
Write-Output ("LOADER=" + $loader)

Write-Output '=== Kill old processes ==='
Get-Process | Where-Object { $_.ProcessName -match 'sakarya-ezan|SakaryaEzan' } | ForEach-Object {
  Write-Output ("KILL " + $_.ProcessName + " " + $_.Id)
  Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue
}
Start-Sleep -Seconds 1

Write-Output '=== Remove Desktop VBS/CMD helpers and bare broken exe ==='
Get-ChildItem -LiteralPath $desktop -ErrorAction SilentlyContinue | Where-Object {
  ($_.Name -match 'Sakarya|Ezan|Hatirlat') -and ($_.Extension -match '\.(vbs|cmd|bat)$')
} | ForEach-Object {
  Write-Output ("REMOVE=" + $_.FullName)
  Remove-Item -LiteralPath $_.FullName -Force
}

Write-Output '=== Install folder under LOCALAPPDATA ==='
New-Item -ItemType Directory -Path $appDir -Force | Out-Null
$destExe = Join-Path $appDir $desktopExeName
Copy-Item -LiteralPath $relExe -Destination $destExe -Force
Copy-Item -LiteralPath $loader -Destination (Join-Path $appDir 'WebView2Loader.dll') -Force

# Copy any other DLLs sitting next to release exe (MinGW runtime if present)
Get-ChildItem -LiteralPath $release -File -Filter '*.dll' -ErrorAction SilentlyContinue | ForEach-Object {
  $dest = Join-Path $appDir $_.Name
  Copy-Item -LiteralPath $_.FullName -Destination $dest -Force
  Write-Output ("COPY_DLL=" + $_.Name)
}

Write-Output '=== App dir contents ==='
Get-ChildItem -LiteralPath $appDir -File | ForEach-Object {
  Write-Output ("APPFILE=" + $_.Name + " size=" + $_.Length)
}

# Verify cfg(dev) still good on app build
$appOut = Get-ChildItem (Join-Path $proj 'src-tauri\target\release\build') -Directory -Filter 'sakarya-ezan-hatirlatici-*' |
  Where-Object { Test-Path (Join-Path $_.FullName 'output') } |
  Sort-Object LastWriteTime -Descending | Select-Object -First 1
if ($appOut) {
  $c = Get-Content -LiteralPath (Join-Path $appOut.FullName 'output') -Raw
  if ($c -match 'cargo:rustc-cfg=dev') { Write-Output 'WARN APP still has cfg(dev)' } else { Write-Output 'APP cfg(dev) ABSENT GOOD' }
}

Write-Output '=== Create Desktop .lnk to LOCALAPPDATA exe (no VBS) ==='
Get-ChildItem -LiteralPath $desktop -Filter 'Sakarya*.lnk' -ErrorAction SilentlyContinue | ForEach-Object {
  Write-Output ("REMOVE_LNK=" + $_.FullName)
  Remove-Item -LiteralPath $_.FullName -Force
}
# Remove bare desktop exe that lacks DLL (causes WebView2Loader error)
$bare = Join-Path $desktop $desktopExeName
if (Test-Path -LiteralPath $bare) {
  Write-Output ("REMOVE_BARE_EXE=" + $bare)
  Remove-Item -LiteralPath $bare -Force
}

$lnkName = 'Sakarya Ezan Hat' + [char]0x0131 + 'rlat' + [char]0x0131 + 'c' + [char]0x0131 + '.lnk'
$lnkPath = Join-Path $desktop $lnkName
$sh = New-Object -ComObject WScript.Shell
$sc = $sh.CreateShortcut($lnkPath)
$sc.TargetPath = $destExe
$sc.WorkingDirectory = $appDir
$sc.WindowStyle = 1
$sc.Description = 'Sakarya Ezan Hatirlatıcı'
$sc.IconLocation = $destExe + ',0'
$sc.Save()
Write-Output ("LNK=" + $lnkPath)
Write-Output ("LNK_TARGET=" + $sc.TargetPath)
Write-Output ("LNK_WORKDIR=" + $sc.WorkingDirectory)

Write-Output '=== Launch via shortcut ==='
Start-Process -FilePath $lnkPath
Start-Sleep -Seconds 5

$alive = Get-Process | Where-Object { $_.ProcessName -match 'sakarya-ezan|SakaryaEzan' }
if ($alive) {
  foreach ($p in $alive) {
    Write-Output ("PROC=" + $p.ProcessName + " pid=" + $p.Id + " path=" + $p.Path)
  }
  Write-Output 'LAUNCH_OK'
} else {
  # Try CIM
  Get-CimInstance Win32_Process -ErrorAction SilentlyContinue |
    Where-Object { $_.ExecutablePath -like '*SakaryaEzan*' } |
    ForEach-Object { Write-Output ("PROC_CIM=" + $_.Name + " " + $_.ProcessId + " " + $_.ExecutablePath) }
  Write-Output 'LAUNCH_NO_PROCESS'
}

# No wscript for our launch
Get-Process wscript,cscript -ErrorAction SilentlyContinue | ForEach-Object {
  Write-Output ("WARN_WSH=" + $_.ProcessName + " " + $_.Id)
}

Write-Output 'DONE'
