$ErrorActionPreference = 'Continue'
$sh = New-Object -ComObject WScript.Shell
$lnkPath = 'C:\Users\lenovo\OneDrive\Desktop\Sakarya Ezan Hatırlatıcı.lnk'
if (Test-Path -LiteralPath $lnkPath) {
  $lnk = $sh.CreateShortcut($lnkPath)
  Write-Output 'LNK_EXISTS=1'
  Write-Output ("TargetPath=" + $lnk.TargetPath)
  Write-Output ("Arguments=" + $lnk.Arguments)
  Write-Output ("WorkingDirectory=" + $lnk.WorkingDirectory)
  Write-Output ("IconLocation=" + $lnk.IconLocation)
} else {
  Write-Output 'LNK_EXISTS=0'
}

foreach ($dir in @(
  'C:\Users\lenovo\OneDrive\Desktop',
  'C:\Users\lenovo\Desktop'
)) {
  if (Test-Path -LiteralPath $dir) {
    Get-ChildItem -LiteralPath $dir -ErrorAction SilentlyContinue |
      Where-Object { $_.Name -match 'Sakarya|Ezan|Hatirlat' } |
      ForEach-Object {
        Write-Output ("ITEM=" + $_.FullName + ' | Len=' + $_.Length + ' | MTime=' + $_.LastWriteTime)
      }
  }
}

# Also search common release/debug binary locations
$candidates = @(
  'C:\Users\lenovo\src\serdivan-ezan-hatirlatici\src-tauri\target\release\SakaryaEzanHatirlatici.exe',
  'C:\Users\lenovo\src\serdivan-ezan-hatirlatici\src-tauri\target\release\sakarya-ezan-hatirlatici.exe',
  'C:\Users\lenovo\src\serdivan-ezan-hatirlatici\src-tauri\target\debug\SakaryaEzanHatirlatici.exe',
  'C:\Users\lenovo\src\serdivan-ezan-hatirlatici\src-tauri\target\debug\sakarya-ezan-hatirlatici.exe'
)
foreach ($c in $candidates) {
  if (Test-Path -LiteralPath $c) {
    $i = Get-Item -LiteralPath $c
    Write-Output ("CANDIDATE=" + $i.FullName + ' | Len=' + $i.Length + ' | MTime=' + $i.LastWriteTime)
  } else {
    Write-Output ("MISSING=" + $c)
  }
}

Get-Process | Where-Object { $_.ProcessName -match 'Sakarya|ezan|hatirlat' } |
  ForEach-Object { Write-Output ("PROC=" + $_.ProcessName + ' pid=' + $_.Id + ' path=' + $_.Path) }
