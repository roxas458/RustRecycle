param([switch]$Remove)
$ErrorActionPreference = 'Stop'
$desktop = [Environment]::GetFolderPath('DesktopDirectory')
$link = Join-Path $desktop 'RustRecycle.lnk'
if ($Remove) {
    if (Test-Path -LiteralPath $link) { Remove-Item -LiteralPath $link }
    return
}
if (Test-Path -LiteralPath $link) { throw 'Shortcut already exists; refusing to overwrite.' }
$exe = Join-Path $PSScriptRoot '..\target\release\rustrecycle.exe'
$exe = (Resolve-Path -LiteralPath $exe).Path
$shell = New-Object -ComObject WScript.Shell
$shortcut = $shell.CreateShortcut($link)
$shortcut.TargetPath = $exe
$shortcut.WorkingDirectory = Split-Path $exe
$shortcut.IconLocation = "$exe,0"
$shortcut.Save()
