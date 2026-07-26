$ErrorActionPreference = 'Continue'

# Resolve lnk via directory listing (avoid Turkish encoding issues in script source)
$desktop = 'C:\Users\lenovo\OneDrive\Desktop'
$lnk = Get-ChildItem -LiteralPath $desktop -Filter '*.lnk' | Where-Object { $_.Name -like 'Sakarya*' } | Select-Object -First 1
if ($lnk) {
  $sh = New-Object -ComObject WScript.Shell
  $sc = $sh.CreateShortcut($lnk.FullName)
  Write-Output ("LNK_FILE=" + $lnk.FullName)
  Write-Output ("LNK_TARGET=" + $sc.TargetPath)
  Write-Output ("LNK_ARGS=" + $sc.Arguments)
  Write-Output ("LNK_WORKDIR=" + $sc.WorkingDirectory)
} else {
  Write-Output 'LNK_FILE=NOT_FOUND'
}

$exe = Join-Path $desktop 'SakaryaEzanHatirlatici.exe'
Write-Output ("EXE_EXISTS=" + (Test-Path -LiteralPath $exe))
if (Test-Path -LiteralPath $exe) {
  $item = Get-Item -LiteralPath $exe
  Write-Output ("EXE_SIZE=" + $item.Length)
  Write-Output ("EXE_MTIME=" + $item.LastWriteTime)
  # Search for localhost:1420 in binary
  $bytes = [System.IO.File]::ReadAllBytes($exe)
  $text = [System.Text.Encoding]::ASCII.GetString($bytes)
  $hasLocalhost = $text.Contains('localhost:1420')
  $hasDevUrl = $text.Contains('http://localhost')
  Write-Output ("CONTAINS_localhost:1420=" + $hasLocalhost)
  Write-Output ("CONTAINS_http://localhost=" + $hasDevUrl)
  # Look for tauri asset protocol hints
  Write-Output ("CONTAINS_tauri://=" + $text.Contains('tauri://'))
  Write-Output ("CONTAINS_asset.localhost=" + $text.Contains('asset.localhost'))
  Write-Output ("CONTAINS_frontendDist=" + $text.Contains('frontendDist'))
}

$rel = 'C:\Users\lenovo\src\serdivan-ezan-hatirlatici\src-tauri\target\release\sakarya-ezan-hatirlatici.exe'
if (Test-Path -LiteralPath $rel) {
  $bytes2 = [System.IO.File]::ReadAllBytes($rel)
  $text2 = [System.Text.Encoding]::ASCII.GetString($bytes2)
  Write-Output ("REL_CONTAINS_localhost:1420=" + $text2.Contains('localhost:1420'))
  Write-Output ("REL_SIZE=" + (Get-Item $rel).Length)
}

# Check dist folder
$dist = 'C:\Users\lenovo\src\serdivan-ezan-hatirlatici\dist'
if (Test-Path $dist) {
  Get-ChildItem $dist -Recurse -File | Select-Object -First 20 | ForEach-Object {
    Write-Output ("DIST=" + $_.FullName.Replace('C:\Users\lenovo\src\serdivan-ezan-hatirlatici\', '') + ' size=' + $_.Length)
  }
} else {
  Write-Output 'DIST=MISSING'
}

# PE subsystem (GUI vs console)
function Get-Subsystem($path) {
  $fs = [System.IO.File]::OpenRead($path)
  $br = New-Object System.IO.BinaryReader($fs)
  $fs.Seek(0x3C, 'Begin') | Out-Null
  $pe = $br.ReadInt32()
  $fs.Seek($pe + 4 + 20 + 68, 'Begin') | Out-Null  # OptionalHeader Subsystem for PE32+? need careful
  # Better: parse properly
  $fs.Seek($pe, 'Begin') | Out-Null
  $sig = $br.ReadUInt32()
  $fs.Seek($pe + 4 + 16, 'Begin') | Out-Null # SizeOfOptionalHeader offset from COFF
  # COFF: Machine(2) NumberOfSections(2) TimeDateStamp(4) PointerToSymbolTable(4) NumberOfSymbols(4) SizeOfOptionalHeader(2) Characteristics(2)
  $fs.Seek($pe + 4, 'Begin') | Out-Null
  $null = $br.ReadUInt16(); $null = $br.ReadUInt16(); $null = $br.ReadUInt32(); $null = $br.ReadUInt32(); $null = $br.ReadUInt32()
  $sizeOpt = $br.ReadUInt16()
  $chars = $br.ReadUInt16()
  $magic = $br.ReadUInt16()
  # Subsystem is at offset 68 in optional header for both PE32 and PE32+
  $fs.Seek($pe + 4 + 20 + 68, 'Begin') | Out-Null
  $subsys = $br.ReadUInt16()
  $br.Close(); $fs.Close()
  return @{ Magic = $magic; Subsystem = $subsys; Characteristics = $chars }
}
if (Test-Path -LiteralPath $exe) {
  $s = Get-Subsystem $exe
  Write-Output ("PE_MAGIC=" + $s.Magic + " SUBSYSTEM=" + $s.Subsystem + " (2=GUI 3=CUI)")
}
